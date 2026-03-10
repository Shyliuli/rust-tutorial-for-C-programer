#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    int id;
    char *name;
    int score;
} Student;

typedef struct {
    Student *arr;
    size_t len;
    size_t cap;
} StudentTable;

static char *cstr_dup(const char *src) {
    size_t len = strlen(src);
    char *dst = malloc(len + 1);
    if (dst == NULL) {
        return NULL;
    }
    memcpy(dst, src, len + 1);
    return dst;
}

static void table_free_all(StudentTable *t) {
    size_t i = 0;
    while (i < t->len) {
        free(t->arr[i].name);
        i += 1;
    }
    free(t->arr);
    t->arr = NULL;
    t->len = 0;
    t->cap = 0;
}

static int table_reserve_one_more(StudentTable *t) {
    if (t->len < t->cap) {
        return 1;
    }

    size_t new_cap = t->cap == 0 ? 4 : t->cap * 2;
    Student *new_arr = realloc(t->arr, new_cap * sizeof(Student));
    if (new_arr == NULL) {
        printf("realloc failed\n");
        return 0;
    }

    t->arr = new_arr;
    t->cap = new_cap;
    return 1;
}

static long table_find_index_by_id(StudentTable *t, int id) {
    size_t i = 0;
    while (i < t->len) {
        if (t->arr[i].id == id) {
            return (long)i;
        }
        i += 1;
    }
    return -1;
}

static int table_add_student(
    StudentTable *t,
    int id,
    const char *name,
    int score
) {
    if (table_find_index_by_id(t, id) >= 0) {
        printf("add failed: id already exists: %d\n", id);
        return 0;
    }

    char *name_copy = cstr_dup(name);
    if (name_copy == NULL) {
        printf("malloc failed\n");
        return 0;
    }

    if (table_reserve_one_more(t) == 0) {
        free(name_copy);
        return 0;
    }

    Student *dst = &t->arr[t->len];
    dst->id = id;
    dst->name = name_copy;
    dst->score = score;
    t->len += 1;
    return 1;
}

static int table_update_student(
    StudentTable *t,
    int id,
    const char *new_name,
    int new_score
) {
    long idx = table_find_index_by_id(t, id);
    if (idx < 0) {
        printf("update failed: id not found: %d\n", id);
        return 0;
    }

    char *name_copy = cstr_dup(new_name);
    if (name_copy == NULL) {
        printf("malloc failed\n");
        return 0;
    }

    Student *p = &t->arr[(size_t)idx];
    free(p->name);
    p->name = name_copy;
    p->score = new_score;
    return 1;
}

static int table_delete_student(StudentTable *t, int id) {
    long idx = table_find_index_by_id(t, id);
    if (idx < 0) {
        printf("delete failed: id not found: %d\n", id);
        return 0;
    }

    free(t->arr[(size_t)idx].name);

    size_t i = (size_t)idx;
    while (i + 1 < t->len) {
        t->arr[i] = t->arr[i + 1];
        i += 1;
    }
    t->len -= 1;
    return 1;
}

static void print_student(const Student *p) {
    printf("id=%-4d name=%-12s score=%d\n", p->id, p->name, p->score);
}

static void table_list_all(StudentTable *t) {
    printf("students: %zu\n", t->len);
    size_t i = 0;
    while (i < t->len) {
        print_student(&t->arr[i]);
        i += 1;
    }
}

static void table_find_and_print(StudentTable *t, int id) {
    long idx = table_find_index_by_id(t, id);
    if (idx < 0) {
        printf("id not found: %d\n", id);
        return;
    }
    print_student(&t->arr[(size_t)idx]);
}

static int student_cmp_score(const void *a, const void *b) {
    const Student *pa = (const Student *)a;
    const Student *pb = (const Student *)b;
    if (pa->score > pb->score) {
        return -1;
    }
    if (pa->score < pb->score) {
        return 1;
    }
    if (pa->id < pb->id) {
        return -1;
    }
    if (pa->id > pb->id) {
        return 1;
    }
    return 0;
}

static void table_sort_by_score(StudentTable *t) {
    if (t->len > 1) {
        qsort(
            t->arr,
            t->len,
            sizeof(Student),
            student_cmp_score
        );
    }
}

static void table_print_stats(StudentTable *t) {
    if (t->len == 0) {
        printf("stats: no students\n");
        return;
    }

    size_t i = 0;
    int sum = 0;
    int best = t->arr[0].score;
    int worst = t->arr[0].score;
    int pass_count = 0;

    while (i < t->len) {
        int score = t->arr[i].score;
        sum += score;
        if (score > best) {
            best = score;
        }
        if (score < worst) {
            worst = score;
        }
        if (score >= 60) {
            pass_count += 1;
        }
        i += 1;
    }

    printf("count      = %zu\n", t->len);
    printf("average    = %.2f\n", (double)sum / (double)t->len);
    printf("best       = %d\n", best);
    printf("worst      = %d\n", worst);
    printf("pass_count = %d\n", pass_count);
}

static int seed_sample(StudentTable *t) {
    struct {
        int id;
        const char *name;
        int score;
    } sample[] = {
        {1001, "Ada", 92},
        {1002, "Bob", 75},
        {1003, "Cindy", 58},
        {1004, "David", 81},
    };
    size_t sample_len = sizeof(sample) / sizeof(sample[0]);

    size_t i = 0;
    while (i < sample_len) {
        if (table_add_student(t, sample[i].id, sample[i].name, sample[i].score) == 0) {
            return 0;
        }
        i += 1;
    }
    return 1;
}

static int run_demo(StudentTable *t) {
    printf("-- initial --\n");
    table_list_all(t);

    printf("\n-- find 1002 --\n");
    table_find_and_print(t, 1002);

    printf("\n-- add 1005 Eric 88 --\n");
    if (table_add_student(t, 1005, "Eric", 88) == 0) {
        return 0;
    }
    table_list_all(t);

    printf("\n-- update 1002 Bobby 95 --\n");
    if (table_update_student(t, 1002, "Bobby", 95) == 0) {
        return 0;
    }
    table_list_all(t);

    printf("\n-- delete 1003 --\n");
    if (table_delete_student(t, 1003) == 0) {
        return 0;
    }
    table_list_all(t);

    printf("\n-- sort by score --\n");
    table_sort_by_score(t);
    table_list_all(t);

    printf("\n-- stats --\n");
    table_print_stats(t);
    return 1;
}

int main(void) {
    StudentTable table = {
        .arr = NULL,
        .len = 0,
        .cap = 0,
    };

    if (seed_sample(&table) != 0) {
        run_demo(&table);
    }
    table_free_all(&table);

    return 0;
}
